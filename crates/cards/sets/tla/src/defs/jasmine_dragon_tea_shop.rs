use crate::helpers::*;
use crate::ids::JASMINE_DRAGON_TEA_SHOP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Jasmine Dragon Tea Shop: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast an Ally spell or activate an ability of an Ally source.
// {5}, {T}: Create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(JASMINE_DRAGON_TEA_SHOP, "Jasmine Dragon Tea Shop")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            // Rule 106.6: a spending restriction.
            restriction: Some(ManaRestriction {
                other_costs: false,
                equip_abilities: false,
                spells: Some(ObjectFilter::spell().subtype("Ally")),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Ally")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(vec![mana("{5}"), Cost::Tap], vec![], create_ally(1))
                .with_text("{5}, {T}: Create a 1/1 white Ally creature token."),
        )
}
