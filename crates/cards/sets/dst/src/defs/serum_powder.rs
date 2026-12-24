use crate::ids::SERUM_POWDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Serum Powder: {T}: Add {C}.
// Any time you could mulligan and this card is in your hand, you may exile all the cards from your hand, then draw that many cards. (You can do this in addition to taking mulligans.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SERUM_POWDER, "Serum Powder", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless).with_text("{T}: Add {C}."))
        .with_ability(Ability::Static(
            StaticAbility::MayExileHandWhenDecidingToMulligan,
        ))
}
