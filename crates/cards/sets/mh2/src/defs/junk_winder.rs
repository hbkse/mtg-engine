use crate::ids::JUNK_WINDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Junk Winder: Affinity for tokens (This spell costs {1} less to cast for each token you control.)
// Whenever a token you control enters, tap target nonland permanent an opponent controls. It doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUNK_WINDER, "Junk Winder", "{5}{U}{U}", &["Serpent"], 5, 6)
        .with_ability(Ability::Affinity(ObjectFilter::permanent().token(true)))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().token(true).you_control()),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rules 502.3 / 611.2a.
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            )
            .with_text("Whenever a token you control enters, tap target nonland permanent an opponent controls. It doesn't untap during its controller's next untap step."),
        )
}
