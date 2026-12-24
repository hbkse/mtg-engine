use crate::ids::DREADMAWS_IRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dreadmaw's Ire: Until end of turn, target attacking creature gets +2/+2 and gains trample and "Whenever this creature deals combat damage to a player, destroy target artifact that player controls."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREADMAWS_IRE, "Dreadmaw's Ire", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .triggering_player_controls(),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                )
                .with_text("Whenever this creature deals combat damage to a player, destroy target artifact that player controls."),
            ),
        ]),
    )
}
