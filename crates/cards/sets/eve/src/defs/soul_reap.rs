use crate::ids::SOUL_REAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Reap: Destroy target nongreen creature. Its controller loses 3 life if you've cast another black spell this turn.
pub fn card() -> CardDefinition {
    // "Another": Soul Reap itself is black, so when you cast it the count
    // includes it (two or more); when you didn't (a copy, or taken from its
    // caster), one is enough. Checked as it resolves.
    let black_spells = || Amount::spells_cast_this_turn(ObjectFilter::spell().color(Color::Black));
    let another_black_spell = Condition::Any(vec![
        Condition::All(vec![
            Condition::YouCastIt,
            Condition::AmountAtLeast {
                amount: black_spells(),
                n: 2,
            },
        ]),
        Condition::All(vec![
            Condition::Not(Box::new(Condition::YouCastIt)),
            Condition::AmountAtLeast {
                amount: black_spells(),
                n: 1,
            },
        ]),
    ]);
    CardDefinition::sorcery(SOUL_REAP, "Soul Reap", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Green),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                another_black_spell,
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Fixed(3),
                },
            ),
        ]),
    )
}
