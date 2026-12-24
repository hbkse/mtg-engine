use crate::helpers::*;
use crate::ids::CALL_FORTH_THE_TEMPEST;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Call Forth the Tempest: Cascade, cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom of your library in a random order. Then do it again.)
// Call Forth the Tempest deals damage to each creature your opponents control equal to the total mana value of other spells you've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CALL_FORTH_THE_TEMPEST,
        "Call Forth the Tempest",
        "{5}{R}{R}{R}",
    )
    .with_ability(Ability::cascade())
    .with_ability(Ability::cascade())
    .spell(
        vec![],
        Effect::seq(vec![
            // The total, a spell at a time: each spell's mana value as it
            // last existed on the stack, its X included (rules 202.3e,
            // 608.2h).
            Effect::SetX(Amount::Fixed(0)),
            Effect::ForEachObject {
                what: Objects::InEvents {
                    event: Box::new(EventFilter::cast(Who::You, ObjectFilter::spell().other())),
                    window: Window::ThisTurn,
                    role: EventRole::Object,
                },
                effect: Box::new(Effect::SetX(Amount::Minus(
                    Box::new(Amount::X),
                    Box::new(Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::ManaValue,
                        }),
                        -1,
                    )),
                ))),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::X,
            },
        ]),
    )
}
