use crate::ids::ENCHANTMENT_ALTERATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Enchantment Alteration: Attach target Aura attached to a creature or land to another permanent of that type.
pub fn card() -> CardDefinition {
    let move_to = |kind: ObjectFilter| {
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, kind.attachable_by(0), 1).named("chosen"),
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::named("chosen"),
            },
        ])
    };
    let on = |kind: ObjectFilter| Condition::Matches {
        what: Objects::Target(0),
        filter: ObjectFilter::permanent().attached_to(kind),
    };
    CardDefinition::instant(ENCHANTMENT_ALTERATION, "Enchantment Alteration", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Aura").attached_to(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
            ),
        )],
        Effect::if_else(
            on(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Land]))),
            move_to(ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land])),
            Effect::if_else(
                on(ObjectFilter::creature()),
                move_to(ObjectFilter::creature()),
                move_to(ObjectFilter::permanent().with_type(CardType::Land)),
            ),
        ),
    )
}
