use crate::helpers::*;
use crate::ids::VENSER_FERVENT_FORGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Venser, Fervent Forger: Flash
// When Venser enters, choose one —
// • Copy target instant or sorcery spell an opponent controls twice. You may choose new targets for the copies.
// • Create two tokens that are copies of target permanent an opponent controls. They gain haste. At the beginning of the next end step, sacrifice them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENSER_FERVENT_FORGER,
        "Venser, Fervent Forger",
        "{4}{R}{R}",
        &["Human", "Sorcerer"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        instant_or_sorcery_spell().opponent_controls(),
                    )],
                    Effect::copy_spell(0).times(2),
                ),
                (
                    vec![TargetSpec::permanent().opponent_controls()],
                    Effect::seq(vec![
                        Effect::CreateTokenCopies { attached_to: None,
                            tapped: false,
                            of: Objects::Target(0),
                            count: Amount::Fixed(2),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: None,
                            except: Default::default(),
                        }
                        .named("created"),
                        gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                        at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                    ]),
                ),
            ],
            false,
        )
        .with_text("When Venser enters, choose one —\n• Copy target instant or sorcery spell an opponent controls twice. You may choose new targets for the copies.\n• Create two tokens that are copies of target permanent an opponent controls. They gain haste. At the beginning of the next end step, sacrifice them."),
    )
}
