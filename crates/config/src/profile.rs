use std::env;

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("var error: {0}")]
    VarError(#[from] env::VarError),

    #[error("invalid profile")]
    InvalidProfile,
}

#[derive(Debug, Clone, Copy)]
pub enum Profile {
    Production,
    Development,
}

const DEFAULT_PROFILE: Profile = Profile::Production;

pub fn load_profile() -> Result<Profile, ProfileError> {
    let env: Result<String, env::VarError> = env::var("PROFILE");
    if let Err(e) = env {
        return match e {
            env::VarError::NotPresent => Ok(DEFAULT_PROFILE),
            _ => Err(e.into())
        }
    }
    let env: String = env.unwrap();
    let profile: Profile = match env.as_str() {
        "PROD" => Profile::Production,
        "DEV" => Profile::Development,
        _ => return Err(ProfileError::InvalidProfile),
    };
    Ok(profile)
}
