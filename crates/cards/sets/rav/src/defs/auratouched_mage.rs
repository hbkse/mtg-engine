use crate::helpers::*;
use crate::ids::AURATOUCHED_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Auratouched Mage: When this creature enters, search your library for an Aura card that could enchant it. If this creature is still on the battlefield, put that Aura card onto the battlefield attached to it. Otherwise, reveal the Aura card and put it into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURATOUCHED_MAGE,
        "Auratouched Mage",
        "{5}{W}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rules 701.23a / 702.5a: an Aura its enchant ability lets
            // enchant this creature (as it last existed, if it has left:
            // 608.2h); found, it stays put until the shuffle.
            Effect::Search {
                shuffle: false,
                filter: ObjectFilter::card_in_library()
                    .subtype("Aura")
                    .could_enchant(ObjectFilter::attached_self()),
                max: mtg_engine_core::effect::Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Stay,
            }.named("found"),
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::attached_self()),
                    n: 1,
                },
                // Rule 303.4f: the effect says what the Aura enchants.
                Effect::put_onto_battlefield(Objects::named("found")).attached_to(Objects::This),
                Effect::seq(vec![
                    Effect::Reveal(Objects::named("found")).named("revealed"),
                    Effect::ReturnToHand(Objects::named("revealed")),
                ]),
            ),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]))
        .with_text("When this creature enters, search your library for an Aura card that could enchant it. If this creature is still on the battlefield, put that Aura card onto the battlefield attached to it. Otherwise, reveal the Aura card and put it into your hand. Then shuffle."),
    )
}
