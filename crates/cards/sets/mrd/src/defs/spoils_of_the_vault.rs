use crate::ids::SPOILS_OF_THE_VAULT;
use mtg_engine_core::Name;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Spoils of the Vault: Choose a card name. Reveal cards from the top of your library until you reveal a card with that name, then put that card into your hand. Exile all other cards revealed this way, and you lose 1 life for each of the exiled cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPOILS_OF_THE_VAULT, "Spoils of the Vault", "{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().chosen_name(),
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            },
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_library().among(Objects::Called(Name::ALL_REVEALED)),
            ))
            .named("exiled"),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::named("exiled"),
            },
        ]),
    )
}
