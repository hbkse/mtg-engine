use crate::ids::THUNDERING_DJINN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thundering Djinn: Flying
// Whenever this creature attacks, it deals damage to any target equal to the number of cards you've drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THUNDERING_DJINN, "Thundering Djinn", "{3}{U}{R}", &["Djinn"], 3, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::cards_drawn_this_turn(),
            },
        )
        .with_text("Whenever this creature attacks, it deals damage to any target equal to the number of cards you've drawn this turn."),
    )
}
