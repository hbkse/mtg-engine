use crate::ids::STRONGHOLD_ARENA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Stronghold Arena: Kicker {G} and/or {W} (You may pay an additional {G} and/or {W} as you cast this spell.)
// When this enchantment enters, you gain 3 life for each time it was kicked.
// Whenever one or more creatures you control deal combat damage to a player, you may reveal the top card of your library and put it into your hand. If you do, you lose life equal to its mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(STRONGHOLD_ARENA, "Stronghold Arena", "{1}{B}")
        .with_ability(Ability::kicker("{G}"))
        .with_ability(Ability::kicker("{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 702.33d: the kicker costs paid for the spell it was.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::TimesKicked,
                        }),
                        3,
                    ),
                },
            )
            .with_text("When this enchantment enters, you gain 3 life for each time it was kicked."),
        )
        .with_ability(
            // Once for each player dealt combat damage (rule 603.2c, "one or
            // more").
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::creature().you_control())
                        .with(EventPredicate::Combat(true))
                        .by(Who::Any),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::ReturnToHand(top()).named("returned"),
                        // The card in hand is the new object it became
                        // (rule 400.7).
                        Effect::LoseLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Quantity {
                                of: Objects::named("returned"),
                                what: Quantity::ManaValue,
                            },
                        },
                    ])),
                },
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, you may reveal the top card of your library and put it into your hand. If you do, you lose life equal to its mana value."),
        )
}
