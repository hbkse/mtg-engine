use crate::helpers::*;
use crate::ids::TEMMET_VIZIER_OF_NAKTAMUN;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Temmet, Vizier of Naktamun: At the beginning of combat on your turn, target creature token you control gets +1/+1 until end of turn and can't be blocked this turn.
// Embalm {3}{W}{U} ({3}{W}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Cleric with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMMET_VIZIER_OF_NAKTAMUN,
        "Temmet, Vizier of Naktamun",
        "{W}{U}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().token(true))],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target creature token you control gets +1/+1 until end of turn and can't be blocked this turn."),
    )
    .with_ability(Ability::embalm("{3}{W}{U}"))
}
