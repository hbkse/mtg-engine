use crate::ids::HALO_CHARGED_SKAAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Halo-Charged Skaab: When this creature enters, each player mills two cards. Then you may put an instant, sorcery, or battle card from your graveyard on top of your library. (To mill two cards, a player puts the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALO_CHARGED_SKAAB,
        "Halo-Charged Skaab",
        "{4}{U}",
        &["Zombie"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery, CardType::Battle])
                    .you_control(),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, each player mills two cards. Then you may put an instant, sorcery, or battle card from your graveyard on top of your library."),
    )
}
