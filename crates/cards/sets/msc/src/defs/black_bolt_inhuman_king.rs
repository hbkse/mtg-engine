use crate::helpers::*;
use crate::ids::BLACK_BOLT_INHUMAN_KING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Black Bolt, Inhuman King: Flying
// Whenever you cast a noncreature spell, Black Bolt gets +2/+2 until end of turn.
// Lethal Voice — Whenever Black Bolt becomes the target of a spell or ability an opponent controls, destroy target nonland permanent that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_BOLT_INHUMAN_KING,
        "Black Bolt, Inhuman King",
        "{2}{W}{U}",
        &["Inhuman", "Noble", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever you cast a noncreature spell, Black Bolt gets +2/+2 until end of turn."),
    )
    .with_ability(
        // "That player": the opponent who controls the spell or ability.
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![TargetSpec::object(nonland_permanent().triggering_player_controls())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Lethal Voice — Whenever Black Bolt becomes the target of a spell or ability an opponent controls, destroy target nonland permanent that player controls."),
    )
}
