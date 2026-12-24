use crate::ids::MANA_SKIMMER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mana Skimmer: Flying
// Whenever this creature deals damage to a player, tap target land that player controls. That land doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANA_SKIMMER, "Mana Skimmer", "{3}{B}", &["Leech"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Any),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .triggering_player_controls(),
                )],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            )
            .with_text("Whenever this creature deals damage to a player, tap target land that player controls. That land doesn't untap during its controller's next untap step."),
        )
}
