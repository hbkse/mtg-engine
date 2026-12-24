use crate::ids::RUNESCALE_STORMBROOD_CHILLING_SCREECH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runescale Stormbrood: Flying
// Whenever you cast a noncreature spell or a Dragon spell, this creature gets +2/+0 until end of turn.
// // Chilling Screech: Counter target spell with mana value 2 or less. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNESCALE_STORMBROOD_CHILLING_SCREECH,
        "Runescale Stormbrood",
        "{3}{R}",
        &["Dragon"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().not_type(mtg_engine_core::card::CardType::Creature),
                    ObjectFilter::spell().subtype("Dragon"),
                ]),
            ),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you cast a noncreature spell or a Dragon spell, this creature gets +2/+0 until end of turn."),
    )
    .with_omen(
        CardDefinition::instant(
            RUNESCALE_STORMBROOD_CHILLING_SCREECH,
            "Chilling Screech",
            "{1}{U}",
        )
        .with_subtypes(&["Omen"])
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(2))],
            Effect::counter(0),
        ),
    )
}
