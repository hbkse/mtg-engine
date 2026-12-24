use crate::helpers::*;
use crate::ids::UNDERCELLAR_SWEEP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ControllerFilter;

// Undercellar Sweep: When this enchantment enters, you take the initiative.
// Whenever you attack, if you or a player you're attacking has the initiative, you create two 1/1 white Soldier creature tokens that are tapped and attacking.
pub fn card() -> CardDefinition {
    // Rule 508.6: "a player you're attacking" is one a creature you control is
    // attacking.
    let attacked_has_it = Condition::ForAnyPlayer {
        players: PlayerRef::WithInitiative,
        condition: Box::new(one_exists(
            creatures_you_control().attacking_player(ControllerFilter::ThatPlayer),
        )),
    };
    CardDefinition::enchantment(UNDERCELLAR_SWEEP, "Undercellar Sweep", "{4}{W}")
        .with_ability(Ability::when_enters(Effect::take_the_initiative()).with_text("When this enchantment enters, you take the initiative."))
        .with_ability(
            Ability::triggered_if(
                Trigger::attack(Who::You, 1),
                Condition::Any(vec![Condition::you_have_the_initiative(), attacked_has_it]),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("clb", token_ids::SOLDIER_1_1_WHITE), 2)
                        .tokens_tapped()
                        .named("created"),
                    // Rule 508.4: you choose what each is attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            )
            .with_text("Whenever you attack, if you or a player you're attacking has the initiative, you create two 1/1 white Soldier creature tokens that are tapped and attacking."),
        )
}
