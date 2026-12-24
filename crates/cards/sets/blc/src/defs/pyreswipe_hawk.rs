use crate::ids::PYRESWIPE_HAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyreswipe Hawk: Flying, haste
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control.
// Whenever you expend 6, gain control of up to one target artifact for as long as you control this creature. (You expend 6 as you spend your sixth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        PYRESWIPE_HAWK,
        "Pyreswipe Hawk",
        "{3}{R}{R}",
        &["Elemental", "Bird"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Aggregate {
                    over: Objects::Matching(artifact().you_control()),
                    what: Aggregate::GreatestManaValue,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 6),
            vec![TargetSpec::object(artifact()).optional()],
            // Rule 611.2b: the duration ends when you lose control of it.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever you expend 6, gain control of up to one target artifact for as long as you control this creature."),
    )
}
