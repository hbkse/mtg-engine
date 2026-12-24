use crate::helpers::*;
use crate::ids::LAUNCH_THE_FLEET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Launch the Fleet: Strive — This spell costs {1} more to cast for each target beyond the first.
// Until end of turn, any number of target creatures each gain "Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and attacking."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAUNCH_THE_FLEET, "Launch the Fleet", "{W}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::until_end_of_turn(
                Objects::EachTarget,
                ContinuousEffectKind::GainAbility(Box::new(
                    Ability::triggered(
                        Trigger::this_attacks(),
                        vec![],
                        Effect::seq(vec![
                            Effect::CreateTokens {
                                player: PlayerRef::Controller,
                                token: Box::new(token("jou", token_ids::SOLDIER_1_1_WHITE)),
                                count: 1.into(),
                                tapped: true,
                                counters: vec![],
                                attached_to: None,
                            }.named("created"),
                            // Rule 508.4: it enters attacking.
                            Effect::PutIntoCombatAttacking(Objects::named("created")),
                        ]),
                    )
                    .with_text("Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and attacking."),
                )),
            ),
        )
}
