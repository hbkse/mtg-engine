use crate::helpers::*;
use crate::ids::CACKLING_IMP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cackling Imp: Flying
// {T}: Target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CACKLING_IMP, "Cackling Imp", "{2}{B}{B}", &["Imp"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                lose(1, PlayerRef::Target(0)),
            )
            .with_text("{T}: Target player loses 1 life."),
        )
}
