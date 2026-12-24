use crate::ids::FLOOD_OF_RECOLLECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flood of Recollection: Return target instant or sorcery card from your graveyard to your hand. Exile Flood of Recollection.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOOD_OF_RECOLLECTION, "Flood of Recollection", "{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own().any_type(&[
                mtg_engine_core::card::CardType::Instant,
                mtg_engine_core::card::CardType::Sorcery,
            ]),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::exile(Objects::This),
        ]),
    )
}
