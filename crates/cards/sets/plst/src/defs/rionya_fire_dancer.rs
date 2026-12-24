use crate::helpers::*;
use crate::ids::RIONYA_FIRE_DANCER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Rionya, Fire Dancer: At the beginning of combat on your turn, create X tokens that are copies of another target creature you control, where X is one plus the number of instant and sorcery spells you've cast this turn. They gain haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIONYA_FIRE_DANCER,
        "Rionya, Fire Dancer",
        "{3}{R}{R}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    tapped: false,
                    of: Objects::Target(0),
                    // Counted as it resolves (608.2h).
                    count: Amount::Plus(
                        Box::new(Amount::spells_cast_this_turn(instant_or_sorcery_spell())),
                        1,
                    ),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions::default(),
                    attached_to: None,
                }
                .named("created"),
                gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create X tokens that are copies of another target creature you control, where X is one plus the number of instant and sorcery spells you've cast this turn. They gain haste. Exile them at the beginning of the next end step."),
    )
}
