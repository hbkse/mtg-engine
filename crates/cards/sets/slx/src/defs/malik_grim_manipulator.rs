use crate::helpers::*;
use crate::ids::MALIK_GRIM_MANIPULATOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Malik, Grim Manipulator: When Malik, Grim Manipulator enters, you and target opponent each secretly choose a creature that player controls. Then those choices are revealed, and that player sacrifices those creatures.
// Whenever an opponent sacrifices a creature, you create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALIK_GRIM_MANIPULATOR,
        "Malik, Grim Manipulator",
        "{2}{R}{W}{B}",
        &["Human", "Rogue"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // With two players, you and target opponent are each player.
                Effect::SecretlyChooseObjects {
                    players: PlayerRef::EachPlayer,
                    filters: vec![
                        ObjectFilter::creature().controlled_by(ControllerFilter::TargetPlayer(0)),
                    ],
                }
                .named("chosen"),
                Effect::sacrifice_by(Objects::named("chosen"), PlayerRef::Target(0)),
            ]),
        )
        .with_text("When Malik, Grim Manipulator enters, you and target opponent each secretly choose a creature that player controls. Then those choices are revealed, and that player sacrifices those creatures."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
        )
        .with_text("Whenever an opponent sacrifices a creature, you create a Treasure token."),
    )
}
