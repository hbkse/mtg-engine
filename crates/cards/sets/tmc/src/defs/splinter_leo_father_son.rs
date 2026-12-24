use crate::helpers::*;
use crate::ids::SPLINTER_LEO_FATHER_SON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Splinter & Leo, Father & Son: When Splinter & Leo enter, choose one or both. Each mode must target a different player.
// • Target player creates a 2/2 red Mutant creature token.
// • Put a +1/+1 counter on each other creature target player controls.
pub fn card() -> CardDefinition {
    // Rule 115.3, as the text says: each mode's player is a different one.
    let target_player = || vec![TargetSpec::player().each_different()];
    CardDefinition::creature(SPLINTER_LEO_FATHER_SON, "Splinter & Leo, Father & Son", "{2}{W}", &["Mutant", "Ninja", "Rat", "Turtle"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered_modal_choose(
                Trigger::this_enters(),
                None,
                2,
                vec![
                    (
                        target_player(),
                        Effect::create_tokens_for(
                            PlayerRef::Target(0),
                            token("tmt", token_ids::MUTANT_2_2_RED),
                            Amount::Fixed(1),
                        ),
                    ),
                    (
                        target_player(),
                        plus_one_counter_on(Objects::Matching(
                            ObjectFilter::creature().controlled_by_target(0).other(),
                        )),
                    ),
                ],
            )
            .choosing_at_least(1)
            .with_text("When Splinter & Leo enter, choose one or both. Each mode must target a different player.\n• Target player creates a 2/2 red Mutant creature token.\n• Put a +1/+1 counter on each other creature target player controls."),
        )
}
