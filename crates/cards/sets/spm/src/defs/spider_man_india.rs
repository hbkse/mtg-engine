use crate::helpers::*;
use crate::ids::SPIDER_MAN_INDIA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spider-Man India: Web-slinging {1}{G}{W} (You may cast this spell for {1}{G}{W} if you also return a tapped creature you control to its owner's hand.)
// Pavitr's Sevā — Whenever you cast a creature spell, put a +1/+1 counter on target creature you control. It gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_INDIA,
        "Spider-Man India",
        "{3}{G}{W}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{1}{G}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
        .with_text("Pavitr's Sevā — Whenever you cast a creature spell, put a +1/+1 counter on target creature you control. It gains flying until end of turn."),
    )
}
