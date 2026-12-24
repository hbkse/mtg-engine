use crate::helpers::*;
use crate::ids::MOONSTONE_EULOGIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Moonstone Eulogist: Flying
// Whenever a creature an opponent controls dies, you create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONSTONE_EULOGIST,
        "Moonstone Eulogist",
        "{3}{B}{B}",
        &["Bat", "Warlock"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creatures()),
            vec![],
            create_blood(Amount::Fixed(1)),
        )
        .with_text("Whenever a creature an opponent controls dies, you create a Blood token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
            ),
            vec![],
            Effect::seq(vec![plus_counter(Objects::This), Effect::gain_life(1)]),
        )
        .with_text("Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and you gain 1 life."),
    )
}
