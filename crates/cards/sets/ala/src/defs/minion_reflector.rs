use crate::helpers::*;
use crate::ids::MINION_REFLECTOR;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Minion Reflector: Whenever a nontoken creature you control enters, you may pay {2}. If you do, create a token that's a copy of that creature, except it has haste and "At the beginning of the end step, sacrifice this permanent."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINION_REFLECTOR, "Minion Reflector", "{5}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::Triggering,
                    count: 1.into(),
                    extra: vec![
                        Ability::Keyword(Keyword::Haste),
                        Ability::triggered(
                            Trigger::step_begins(Step::End, Who::Any),
                            vec![],
                            Effect::Sacrifice {
                                what: Objects::This,
                                player: None,
                            },
                        )
                        .with_text("At the beginning of the end step, sacrifice this permanent."),
                    ],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
})),
                otherwise: None,
            },
        )
        .with_text("Whenever a nontoken creature you control enters, you may pay {2}. If you do, create a token that's a copy of that creature, except it has haste and \"At the beginning of the end step, sacrifice this permanent.\""),
    )
}
