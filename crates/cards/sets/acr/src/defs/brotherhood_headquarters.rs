use crate::helpers::*;
use crate::ids::BROTHERHOOD_HEADQUARTERS;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Brotherhood Headquarters: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast an Assassin spell or a spell that has freerunning, or to activate an ability of an Assassin source.
pub fn card() -> CardDefinition {
    CardDefinition::land(BROTHERHOOD_HEADQUARTERS, "Brotherhood Headquarters")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Assassin"),
                    ObjectFilter::spell().with_keyword_ability(KeywordAbility::Freerunning, true),
                ])),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Assassin")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
