use crate::ids::ATTENTIVE_SKYWARDEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Attentive Skywarden: Flying
// Whenever this creature deals combat damage to a player or battle, transform up to one target Incubator token you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTENTIVE_SKYWARDEN,
        "Attentive Skywarden",
        "{2}{W}",
        &["Phyrexian", "Kor"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Incubator")
                    .token(true)
                    .you_control(),
            )
            .optional()],
            Effect::Transform(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player or battle, transform up to one target Incubator token you control."),
    )
}
