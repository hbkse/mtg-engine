use crate::helpers::*;
use crate::ids::TROMP_THE_DOMAINS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tromp the Domains: Domain — Until end of turn, creatures you control gain trample and get +1/+1 for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the creatures are those you control as it resolves.
    let creatures = || Objects::Matching(creatures_you_control());
    CardDefinition::sorcery(TROMP_THE_DOMAINS, "Tromp the Domains", "{5}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: creatures(),
                power: domain(),
                toughness: domain(),
            },
            Effect::gain_keyword(creatures(), Keyword::Trample),
        ]),
    )
}
