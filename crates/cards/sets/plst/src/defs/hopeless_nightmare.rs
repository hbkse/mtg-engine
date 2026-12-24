use crate::helpers::*;
use crate::ids::HOPELESS_NIGHTMARE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hopeless Nightmare: When this enchantment enters, each opponent discards a card and loses 2 life.
// When this enchantment is put into a graveyard from the battlefield, scry 2.
// {2}{B}: Sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOPELESS_NIGHTMARE, "Hopeless Nightmare", "{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachOpponent,
                    count: Some(Amount::Fixed(1)),
                },
                lose(2, PlayerRef::EachOpponent),
            ]))
            .with_text(
                "When this enchantment enters, each opponent discards a card and loses 2 life.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::scry(2),
            )
            .with_text(
                "When this enchantment is put into a graveyard from the battlefield, scry 2.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}")],
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("{2}{B}: Sacrifice this enchantment."),
        )
}
