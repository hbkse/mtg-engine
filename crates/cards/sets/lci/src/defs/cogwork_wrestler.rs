use crate::helpers::*;
use crate::ids::COGWORK_WRESTLER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cogwork Wrestler: Flash
// When this creature enters, target creature an opponent controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COGWORK_WRESTLER, "Cogwork Wrestler", "{U}", &["Gnome"], 1, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::pump(0, -2, 0),
            )
            .with_text("When this creature enters, target creature an opponent controls gets -2/-0 until end of turn."),
        )
}
