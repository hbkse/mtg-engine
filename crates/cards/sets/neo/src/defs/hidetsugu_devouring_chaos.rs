use crate::helpers::*;
use crate::ids::HIDETSUGU_DEVOURING_CHAOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayUntil, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidetsugu, Devouring Chaos: {B}, Sacrifice a creature: Scry 2.
// {2}{R}, {T}: Exile the top card of your library. You may play that card this turn. When you exile a nonland card this way, Hidetsugu deals damage equal to the exiled card's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIDETSUGU_DEVOURING_CHAOS,
        "Hidetsugu, Devouring Chaos",
        "{3}{B}",
        &["Ogre", "Demon"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            Effect::scry(2),
        )
        .with_text("{B}, Sacrifice a creature: Scry 2."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                may_play_top(1, None, PlayUntil::EndOfTurn).named("exiled"),
                // Rule 603.12: "When you exile a nonland card this way".
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::card_in_exile().not_type(CardType::Land),
                    },
                    Effect::seq(vec![
                        Effect::SetX(Amount::Quantity {
                            of: Objects::named("exiled"),
                            what: Quantity::ManaValue,
                        }),
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target()],
                            effect: Box::new(Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(0),
                                amount: Amount::X,
                            }),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("{2}{R}, {T}: Exile the top card of your library. You may play that card this turn. When you exile a nonland card this way, Hidetsugu deals damage equal to the exiled card's mana value to any target."),
    )
}
