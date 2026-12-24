use crate::helpers::*;
use crate::ids::COMMANDER_SOFIA_DAGUERRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Commander Sofia Daguerre: Flash
// Crash Landing — When Commander Sofia Daguerre enters, destroy up to one target legendary permanent. That permanent's controller creates a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMMANDER_SOFIA_DAGUERRE, "Commander Sofia Daguerre", "{3}{W}", &["Human", "Pilot"], 1, 3)
        .legendary()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(
                ObjectFilter::permanent().supertype(Supertype::Legendary),
            )
            .optional()], Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Its controller, or its last one once it's destroyed (608.2h),
                // whether or not it was destroyed.
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("pip", token_ids::JUNK),
                    Amount::Fixed(1),
                ),
            ]))
            .with_text("Crash Landing — When Commander Sofia Daguerre enters, destroy up to one target legendary permanent. That permanent's controller creates a Junk token."),
        )
}
