use crate::ids::BY_INVITATION_ONLY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// By Invitation Only: Choose a number between 0 and 13. Each player sacrifices that many creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BY_INVITATION_ONLY, "By Invitation Only", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseNumber {
                min: 0,
                max: Some(Amount::Fixed(13)),
            },
            Effect::PlayerSacrifices {
                // Rule 101.4: each player chooses in turn order, then all of them
                // are sacrificed at once.
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::ChosenNumber,
            },
        ]),
    )
}
