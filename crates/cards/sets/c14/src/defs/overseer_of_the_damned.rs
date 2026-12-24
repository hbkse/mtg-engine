use crate::helpers::*;
use crate::ids::OVERSEER_OF_THE_DAMNED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Overseer of the Damned: Flying
// When this creature enters, you may destroy target creature.
// Whenever a nontoken creature an opponent controls dies, create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OVERSEER_OF_THE_DAMNED, "Overseer of the Damned", "{5}{B}{B}", &["Demon"], 5, 5)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls().token(false)),
            vec![],
            Effect::create_tokens(token("c14", token_ids::ZOMBIE_2_2_BLACK), 1).tokens_tapped(),
        )
        .with_text("Whenever a nontoken creature an opponent controls dies, create a tapped 2/2 black Zombie creature token."),
    )
}
