use crate::ids::SCRAPPY_BRUISER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrappy Bruiser: Whenever this creature attacks, up to one target attacking creature gets +2/+0 and gains trample until end of turn. Return that creature to its owner's hand at end of combat. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPPY_BRUISER,
        "Scrappy Bruiser",
        "{3}{R}",
        &["Raccoon", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking()).optional()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::delayed(DelayedAt::EndOfCombat, Effect::ReturnToHand(Objects::Target(0))),
            ]),
        )
        .with_text("Whenever this creature attacks, up to one target attacking creature gets +2/+0 and gains trample until end of turn. Return that creature to its owner's hand at end of combat."),
    )
}
