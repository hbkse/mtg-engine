use crate::helpers::*;
use crate::ids::JESKAI_REVELATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Jeskai Revelation: Return target spell or permanent to its owner's hand. Jeskai Revelation deals 4 damage to any target. Create two 1/1 white Monk creature tokens with prowess. Draw two cards. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JESKAI_REVELATION, "Jeskai Revelation", "{4}{U}{R}{W}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::spell(), ObjectFilter::permanent()]),
            ),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::damage(4, 1),
            Effect::create_tokens(token("tdm", token_ids::MONK_1_1_WHITE), 2),
            Effect::draw(2),
            Effect::gain_life(4),
        ]),
    )
}
