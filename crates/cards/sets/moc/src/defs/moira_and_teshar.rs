use crate::helpers::*;
use crate::ids::MOIRA_AND_TESHAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Moira and Teshar: Flying
// Whenever you cast a historic spell, return target nonland permanent card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOIRA_AND_TESHAR,
        "Moira and Teshar",
        "{3}{W}{B}",
        &["Phyrexian", "Spirit", "Bird"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![TargetSpec::object(
                nonland_permanent_card_in_your_graveyard().not_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                Effect::Continuous {
                    what: Objects::named("entered"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                        Keyword::Haste,
                    ))),
                    until_end_of_turn: false,
                },
                Effect::exile_instead_of_leaving(Objects::named("entered")),
                at_next_end_step(Effect::exile(Objects::named("entered"))),
            ]),
        )
        .with_text("Whenever you cast a historic spell, return target nonland permanent card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else."),
    )
}
