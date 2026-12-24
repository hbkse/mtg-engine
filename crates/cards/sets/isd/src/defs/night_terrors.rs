use crate::ids::NIGHT_TERRORS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Night Terrors: Target player reveals their hand. You choose a nonland card from it. Exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHT_TERRORS, "Night Terrors", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
            min: 1,
            max: 1,
            destination: CardDestination::Exile,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
