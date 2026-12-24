use crate::helpers::*;
use crate::ids::ELDER_PINE_OF_JUKAI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Elder Pine of Jukai: Whenever you cast a Spirit or Arcane spell, reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest on the bottom of your library in any order.
// Soulshift 2 (When this creature dies, you may return target Spirit card with mana value 2 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_PINE_OF_JUKAI, "Elder Pine of Jukai", "{2}{G}", &["Spirit"], 2, 1)
.with_ability(Ability::soulshift(2))
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::seq(vec![
    Effect::Reveal(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(3)) }),
    Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::TopOfLibrary(3), filter: ObjectFilter::card_in_library().with_type(CardType::Land), min: u32::MAX, max: u32::MAX, destination: CardDestination::Hand, rest: RestDestination::BottomOfLibraryAnyOrder, together: vec![] },
])).with_text("Whenever you cast a Spirit or Arcane spell, reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest on the bottom of your library in any order."))
}
