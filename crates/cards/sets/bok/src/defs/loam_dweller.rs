use crate::helpers::*;
use crate::ids::LOAM_DWELLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Loam Dweller: Whenever you cast a Spirit or Arcane spell, you may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOAM_DWELLER, "Loam Dweller", "{1}{G}", &["Spirit"], 2, 2)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::Stay,
            together: vec![],
        }).with_text("Whenever you cast a Spirit or Arcane spell, you may put a land card from your hand onto the battlefield tapped."))
}
