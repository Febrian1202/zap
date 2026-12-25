use super::input::TextInput;
use crate::core::storage::Auth;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthKind {
    None,
    Basic,
    Bearer,
}

impl AuthKind {
    const ALL: [Self; 3] = [Self::None, Self::Basic, Self::Bearer];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Tanpa auth",
            Self::Basic => "Basic",
            Self::Bearer => "Bearer",
        }
    }
}

/// Isian auth: baris jenis, lalu isian milik jenis itu.
#[derive(Debug)]
pub struct AuthEditor {
    kind: AuthKind,
    // Semua isian disimpan, supaya mengganti jenis lalu kembali tidak menghapus ketikan.
    user: TextInput,
    password: TextInput,
    token: TextInput,
    // Baris 0 adalah jenis.
    row: usize,
}

impl AuthEditor {
    pub fn new(auth: Option<&Auth>) -> Self {
        let (kind, user, password, token) = match auth {
            None => (AuthKind::None, "", "", ""),
            Some(Auth::Basic { user, password }) => {
                (AuthKind::Basic, user.as_str(), password.as_str(), "")
            }
            Some(Auth::Bearer { token }) => (AuthKind::Bearer, "", "", token.as_str()),
        };
        Self {
            kind,
            user: TextInput::new(user),
            password: TextInput::new(password),
            token: TextInput::new(token),
            row: 0,
        }
    }

    pub fn to_auth(&self) -> Option<Auth> {
        match self.kind {
            AuthKind::None => None,
            AuthKind::Basic => Some(Auth::Basic {
                user: self.user.text().to_string(),
                password: self.password.text().to_string(),
            }),
            AuthKind::Bearer => Some(Auth::Bearer {
                token: self.token.text().to_string(),
            }),
        }
    }

    pub fn kind(&self) -> AuthKind {
        self.kind
    }

    /// Baris yang aktif. Baris 0 adalah jenis, sisanya sesuai urutan `fields_mut`.
    pub fn row(&self) -> usize {
        self.row
    }

    /// Isian milik jenis yang dipilih, beserta labelnya.
    pub fn fields_mut(&mut self) -> Vec<(&'static str, &mut TextInput)> {
        match self.kind {
            AuthKind::None => Vec::new(),
            AuthKind::Basic => vec![("User", &mut self.user), ("Sandi", &mut self.password)],
            AuthKind::Bearer => vec![("Token", &mut self.token)],
        }
    }

    /// Isian yang aktif. `None` di baris jenis.
    pub fn active_field(&mut self) -> Option<&mut TextInput> {
        let index = self.row.checked_sub(1)?;
        self.fields_mut()
            .into_iter()
            .nth(index)
            .map(|(_, input)| input)
    }

    /// Naik satu baris. `false` kalau sudah di baris jenis.
    pub fn up(&mut self) -> bool {
        let can_move = self.row > 0;
        self.row = self.row.saturating_sub(1);
        can_move
    }

    pub fn down(&mut self) {
        self.row = (self.row + 1).min(self.fields_mut().len());
    }

    pub fn next_kind(&mut self) {
        self.shift_kind(1);
    }

    pub fn previous_kind(&mut self) {
        self.shift_kind(AuthKind::ALL.len() - 1);
    }

    // Berputar dari jenis terakhir ke yang pertama.
    fn shift_kind(&mut self, step: usize) {
        self.kind = AuthKind::ALL
            .into_iter()
            .cycle()
            .skip_while(|kind| *kind != self.kind)
            .nth(step)
            .unwrap_or(self.kind);
    }
}
