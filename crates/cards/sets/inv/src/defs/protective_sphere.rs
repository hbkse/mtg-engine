use crate::helpers::*;
use crate::ids::PROTECTIVE_SPHERE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, ManaSpent, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Protective Sphere: {1}, Pay 1 life: Prevent all damage that would be dealt to you this turn by a source of your choice that shares a color with the mana spent on this activation cost. (Colorless mana prevents no damage.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    // Of a color some of the mana spent was (rules 602.2b, 105.1).
    let colored = any().any_of(
        Color::ALL
            .iter()
            .map(|c| {
                any().color(*c).amount_for_it_at_least(
                    Amount::ManaSpentToActivate(ManaSpent::OfType(ManaType::from_color(*c))),
                    1,
                )
            })
            .collect(),
    );
    CardDefinition::enchantment(PROTECTIVE_SPHERE, "Protective Sphere", "{2}{W}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::PayLife(1)],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller)).from_chosen_source(colored),
        )
        .with_text("{1}, Pay 1 life: Prevent all damage that would be dealt to you this turn by a source of your choice that shares a color with the mana spent on this activation cost. (Colorless mana prevents no damage.)"),
    )
}
