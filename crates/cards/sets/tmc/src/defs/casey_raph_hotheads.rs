use crate::helpers::*;
use crate::ids::CASEY_RAPH_HOTHEADS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Casey & Raph, Hotheads: When Casey & Raph enter, choose one or both. Each mode must target a different player.
// • Target player exiles the top card of their library. Until that player's next end step, they may play that card without paying its mana cost.
// • Target player creates two Treasure tokens.
pub fn card() -> CardDefinition {
    // Each mode's player is a different one.
    let target_player = || vec![TargetSpec::player().each_different()];
    CardDefinition::creature(
        CASEY_RAPH_HOTHEADS,
        "Casey & Raph, Hotheads",
        "{4}{R}",
        &["Mutant", "Ninja", "Human", "Turtle"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (
                    target_player(),
                    Effect::seq(vec![
                        Effect::performed_by(
                            PlayerRef::Target(0),
                            Effect::exile(Objects::TopOfLibrary {
                                of: PlayerRef::Target(0),
                                count: Box::new(Amount::Fixed(1)),
                            })
                            .named("exiled"),
                        ),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::ThatPlayersNextEndStep,
                            free: true,
                            cast_only: false,
                            terms: PlayTerms {
                                player: Some(PlayerRef::Target(0)),
                                ..Default::default()
                            },
                        },
                    ]),
                ),
                (
                    target_player(),
                    Effect::create_tokens_for(
                        PlayerRef::Target(0),
                        token("tmc", token_ids::TREASURE),
                        Amount::Fixed(2),
                    ),
                ),
            ],
        )
        .choosing_at_least(1)
        .with_text("When Casey & Raph enter, choose one or both. Each mode must target a different player.\n• Target player exiles the top card of their library. Until that player's next end step, they may play that card without paying its mana cost.\n• Target player creates two Treasure tokens."),
    )
}
