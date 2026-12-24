use crate::ids::JUDGE_UNWORTHY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Judge Unworthy: Choose target attacking or blocking creature. Scry 3, then reveal the top card of your library. Judge Unworthy deals damage equal to that card's mana value to that creature.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::instant(JUDGE_UNWORTHY, "Judge Unworthy", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().with(
            Predicate::AnyOf(vec![
                ObjectFilter::creature().attacking(),
                ObjectFilter::creature().is_blocking(),
            ]),
        ))],
        Effect::seq(vec![
            Effect::scry(3),
            // The top card stays where it is, revealed; its mana value is
            // the damage (0 with an empty library).
            Effect::Reveal(top()),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: top(),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
