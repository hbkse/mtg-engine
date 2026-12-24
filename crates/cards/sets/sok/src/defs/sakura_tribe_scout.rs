use crate::ids::SAKURA_TRIBE_SCOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Sakura-Tribe Scout: {T}: You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAKURA_TRIBE_SCOUT,
        "Sakura-Tribe Scout",
        "{G}",
        &["Snake", "Shaman", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{T}: You may put a land card from your hand onto the battlefield."),
    )
}
