use crate::helpers::*;
use crate::ids::INFERNAL_KIRIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Infernal Kirin: Flying
// Whenever you cast a Spirit or Arcane spell, target player reveals their hand and discards all cards with that spell's mana value.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(INFERNAL_KIRIN, "Infernal Kirin", "{2}{B}{B}", &["Kirin", "Spirit"], 3, 3)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::player()], Effect::seq(vec![Effect::Reveal(Objects::Matching(hand())), Effect::DiscardObjects(Objects::Matching(hand().mana_value_amount(that_spells_mana_value())))])).with_text("Whenever you cast a Spirit or Arcane spell, target player reveals their hand and discards all cards with that spell's mana value."))
}
