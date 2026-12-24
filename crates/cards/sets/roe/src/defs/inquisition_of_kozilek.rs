use crate::ids::INQUISITION_OF_KOZILEK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inquisition of Kozilek: Target player reveals their hand. You choose a nonland card from it with mana value 3 or less. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INQUISITION_OF_KOZILEK, "Inquisition of Kozilek", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand()
                .not_type(CardType::Land)
                .max_mana_value(3),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
