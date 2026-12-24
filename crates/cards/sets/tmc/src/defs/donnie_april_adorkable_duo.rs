use crate::ids::DONNIE_APRIL_ADORKABLE_DUO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Donnie & April, Adorkable Duo: When Donnie & April enter, choose one or both. Each mode must target a different player.
// • Target player draws two cards.
// • Target player returns an artifact, instant, or sorcery card from their graveyard to their hand.
pub fn card() -> CardDefinition {
    // Rule 115.3, as the text says: each mode's player is a different one.
    let target_player = || vec![TargetSpec::player().each_different()];
    CardDefinition::creature(DONNIE_APRIL_ADORKABLE_DUO, "Donnie & April, Adorkable Duo", "{4}{U}", &["Mutant", "Ninja", "Human", "Turtle"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered_modal_choose(
                Trigger::this_enters(),
                None,
                2,
                vec![
                    (
                        target_player(),
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(2),
                        },
                    ),
                    (
                        target_player(),
                        // Rule 608.2d: that player chooses the card.
                        Effect::ChooseCards {
                            chooser: PlayerRef::Target(0),
                            from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                            filter: ObjectFilter::card_in_graveyard().any_type(&[
                                CardType::Artifact,
                                CardType::Instant,
                                CardType::Sorcery,
                            ]),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Hand,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ),
                ],
            )
            .choosing_at_least(1)
            .with_text("When Donnie & April enter, choose one or both. Each mode must target a different player.\n• Target player draws two cards.\n• Target player returns an artifact, instant, or sorcery card from their graveyard to their hand."),
        )
}
