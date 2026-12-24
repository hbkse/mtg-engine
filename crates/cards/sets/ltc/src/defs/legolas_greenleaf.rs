use crate::helpers::*;
use crate::ids::LEGOLAS_GREENLEAF;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Legolas Greenleaf: Reach
// Legolas can't be blocked by creatures with power 2 or less.
// Whenever another legendary creature you control enters, put a +1/+1 counter on Legolas.
// Whenever Legolas deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEGOLAS_GREENLEAF, "Legolas Greenleaf", "{2}{G}", &["Elf", "Archer"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().supertype(Supertype::Legendary).other()),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever another legendary creature you control enters, put a +1/+1 counter on Legolas."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever Legolas deals combat damage to a player, draw a card."),
        )
}
