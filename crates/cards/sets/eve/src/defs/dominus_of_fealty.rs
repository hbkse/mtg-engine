use crate::ids::DOMINUS_OF_FEALTY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dominus of Fealty: Flying
// At the beginning of your upkeep, you may gain control of target permanent until end of turn. If you do, untap it and it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMINUS_OF_FEALTY,
        "Dominus of Fealty",
        "{U/R}{U/R}{U/R}{U/R}{U/R}",
        &["Spirit", "Avatar"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // A required target; whether to apply the effect is chosen as it
        // resolves, even for a permanent you already control.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may gain control of target permanent until end of turn. If you do, untap it and it gains haste until end of turn."),
    )
}
