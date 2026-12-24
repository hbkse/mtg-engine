use crate::helpers::*;
use crate::ids::SERAH_FARRON_CRYSTALLIZED_SERAH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Serah Farron: The first legendary creature spell you cast each turn costs {2} less to cast.
// At the beginning of combat on your turn, if you control two or more other legendary creatures, you may transform Serah Farron.
// // Crystallized Serah: The first legendary creature spell you cast each turn costs {2} less to cast.
// Legendary creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    let legendary_creature_spell = || {
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .supertype(mtg_engine_core::card::Supertype::Legendary)
    };
    // Until you've cast a legendary creature spell this turn, the next one
    // you cast is the first (rule 601.2i: the spell being cast isn't counted
    // yet).
    let cost_reduction = || {
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                legendary_creature_spell(),
            )))),
            StaticAbility::CostReduction {
                spells: legendary_creature_spell(),
                amount: 2,
                per: None,
            },
        )
    };
    let legendary_creatures = || {
        ObjectFilter::creature()
            .supertype(mtg_engine_core::card::Supertype::Legendary)
            .you_control()
    };
    CardDefinition::creature(
        SERAH_FARRON_CRYSTALLIZED_SERAH,
        "Serah Farron",
        "{1}{G}{W}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(cost_reduction())
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(legendary_creatures().other(), 2),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("At the beginning of combat on your turn, if you control two or more other legendary creatures, you may transform Serah Farron."),
    )
    .with_back_face(
        CardDefinition::artifact(SERAH_FARRON_CRYSTALLIZED_SERAH, "Crystallized Serah", "")
            .legendary()
            .with_color_indicator(&[Color::Green, Color::White])
            .with_ability(cost_reduction())
            .with_ability(Ability::anthem(legendary_creatures(), 2, 2)),
    )
}
