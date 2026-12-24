use crate::ids::ROT_WOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rot Wolf: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Whenever a creature dealt damage by Rot Wolf this turn dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROT_WOLF, "Rot Wolf", "{2}{G}", &["Phyrexian", "Wolf"], 2, 2)
        .with_keywords(&[Keyword::Infect])
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::creature().with(Predicate::Source(SourceRelation::DamagedByIt)),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text(
                "Whenever a creature dealt damage by Rot Wolf this turn dies, you may draw a card.",
            ),
        )
}
