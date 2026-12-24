use crate::helpers::*;
use crate::ids::DEAD_MANS_CHEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity, That,
};
use mtg_engine_core::target::ObjectFilter;

// Dead Man's Chest: Enchant creature an opponent controls
// When enchanted creature dies, exile cards equal to its power from the top of its owner's library. You may cast spells from among those cards for as long as they remain exiled, and mana of any type can be spent to cast them.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEAD_MANS_CHEST,
        "Dead Man's Chest",
        "{1}{B}",
        opponents_creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::OwnerOf(That::Triggering),
                    // Rule 608.2h: its power as it last existed.
                    count: Box::new(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    }),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When enchanted creature dies, exile cards equal to its power from the top of its owner's library. You may cast spells from among those cards for as long as they remain exiled, and mana of any type can be spent to cast them."),
    )
}
