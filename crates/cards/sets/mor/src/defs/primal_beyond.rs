use crate::helpers::*;
use crate::ids::PRIMAL_BEYOND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Primal Beyond: As this land enters, you may reveal an Elemental card from your hand. If you don't, this land enters tapped.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast an Elemental spell or activate an ability of an Elemental.
pub fn card() -> CardDefinition {
    CardDefinition::land(PRIMAL_BEYOND, "Primal Beyond")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Elemental"),
            ),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            // Rule 106.6: an Elemental spell (kindred ones too) or an
            // ability of an Elemental permanent.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Elemental")),
                abilities_of: Some(ObjectFilter::permanent().subtype("Elemental")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
