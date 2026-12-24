use crate::helpers::*;
use crate::ids::THREE_DOG_GALAXY_NEWS_DJ;
use mtg_engine_core::Name;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Three Dog, Galaxy News DJ: Whenever you attack, you may pay {2} and sacrifice an Aura attached to Three Dog. When you sacrifice an Aura this way, for each other attacking creature you control, create a token that's a copy of that Aura attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THREE_DOG_GALAXY_NEWS_DJ,
        "Three Dog, Galaxy News DJ",
        "{1}{R}{W}",
        &["Human", "Bard"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndSacrifice {
                    mana: cost("{2}"),
                    filter: ObjectFilter::permanent()
                        .subtype("Aura")
                        .you_control()
                        .with(Predicate::Source(SourceRelation::AttachedToIt)),
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    // The Aura sacrificed, as it last existed.
                    effect: Box::new(
                        token_copy(Objects::Called(Name::PAID), CopyExceptions::default())
                            .attached_to(Objects::Matching(
                                ObjectFilter::creature().you_control().attacking().other(),
                            )),
                    ),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may pay {2} and sacrifice an Aura attached to Three Dog. When you sacrifice an Aura this way, for each other attacking creature you control, create a token that's a copy of that Aura attached to that creature."),
    )
}
