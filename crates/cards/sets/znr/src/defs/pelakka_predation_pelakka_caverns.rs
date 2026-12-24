use crate::ids::PELAKKA_PREDATION_PELAKKA_CAVERNS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pelakka Predation: Target opponent reveals their hand. You choose a card from it with mana value 3 or greater. That player discards that card.
// // Pelakka Caverns: This land enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        PELAKKA_PREDATION_PELAKKA_CAVERNS,
        "Pelakka Predation",
        "{2}{B}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand().min_mana_value(3),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
    .with_modal_back_face(
        CardDefinition::land(PELAKKA_PREDATION_PELAKKA_CAVERNS, "Pelakka Caverns")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Black)),
    )
}
