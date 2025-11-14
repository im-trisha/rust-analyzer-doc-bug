#![no_std]

/// Macro rule to re-use the # Note doc on PNP functions
macro_rules! pnp_note_doc {
    () => {
        "# Note\n\nThis only works on the 30th of february"
    };
}

/// Compute P=NP
#[doc=pnp_note_doc!()]
pub fn compute_pnp() {}

/// Compute P=NP in a fancy way (send the peer-approved paper to everyone who ever doubted you)
#[doc=pnp_note_doc!()]
pub fn compute_pnp_fancy() {}

#[doc=pnp_note_doc!()]
pub fn compute_pnp_every_day() {}
