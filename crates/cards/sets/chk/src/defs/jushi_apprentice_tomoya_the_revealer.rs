use crate::helpers::*;
use crate::ids::JUSHI_APPRENTICE_TOMOYA_THE_REVEALER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Jushi Apprentice: {2}{U}, {T}: Draw a card. If you have nine or more cards in hand, flip this creature.
// // Tomoya the Revealer: {3}{U}{U}, {T}: Target player draws X cards, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUSHI_APPRENTICE_TOMOYA_THE_REVEALER, "Jushi Apprentice", "{1}{U}", &["Human", "Wizard"], 1, 2)
.with_ability(Ability::activated(vec![mana("{2}{U}"), Cost::Tap], vec![], Effect::seq(vec![Effect::draw(1), Effect::when(cards_in_hand_at_least(9), Effect::Flip(Objects::This))])).with_text("{2}{U}, {T}: Draw a card. If you have nine or more cards in hand, flip this creature."))
.flips_into(CardDefinition::creature(JUSHI_APPRENTICE_TOMOYA_THE_REVEALER, "Tomoya the Revealer", "", &["Human", "Wizard"], 2, 3)
.legendary()
.with_ability(Ability::activated(vec![mana("{3}{U}{U}"), Cost::Tap], vec![TargetSpec::player()], Effect::DrawCards { player: PlayerRef::Target(0), count: cards_in_your_hand() }).with_text("{3}{U}{U}, {T}: Target player draws X cards, where X is the number of cards in your hand.")))
}
