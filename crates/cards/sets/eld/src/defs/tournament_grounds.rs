use crate::helpers::*;
use crate::ids::TOURNAMENT_GROUNDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Tournament Grounds: {T}: Add {C}.
// {T}: Add {R}, {W}, or {B}. Spend this mana only to cast a Knight or Equipment spell.
pub fn card() -> CardDefinition {
    CardDefinition::land(TOURNAMENT_GROUNDS, "Tournament Grounds")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: vec![ManaType::Red, ManaType::White, ManaType::Black],
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Knight"),
                    ObjectFilter::spell().subtype("Equipment"),
                ])),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
