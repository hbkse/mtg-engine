use crate::ids::FORBID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forbid: Buyback—Discard two cards. (You may discard two cards in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORBID, "Forbid", "{1}{U}{U}")
        .with_ability(Ability::buyback_with(vec![Cost::discard_cards(
            ObjectFilter::card_in_hand(),
            2,
            vec![],
        )]))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
