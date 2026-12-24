use crate::helpers::*;
use crate::ids::AGAINST_ALL_ODDS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Against All Odds: Choose one or both —
// • Exile target artifact or creature you control, then return it to the battlefield under its owner's control.
// • Return target artifact or creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGAINST_ALL_ODDS, "Against All Odds", "{3}{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(artifact_or_creature().you_control())],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        // "Return it": the object it became in exile (400.7j).
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .max_mana_value(3),
                    )],
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
