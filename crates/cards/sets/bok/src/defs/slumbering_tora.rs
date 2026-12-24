use crate::helpers::*;
use crate::ids::SLUMBERING_TORA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Slumbering Tora: {2}, Discard a Spirit or Arcane card: This artifact becomes an X/X Cat artifact creature until end of turn, where X is the discarded card's mana value.
pub fn card() -> CardDefinition {
    let discarded = || Amount::Aggregate {
        over: Objects::DiscardedForCost,
        what: Aggregate::TotalManaValue,
    };
    CardDefinition::artifact(SLUMBERING_TORA, "Slumbering Tora", "{3}")
.with_ability(Ability::activated(vec![mana("{2}"), Cost::DiscardMatching(ObjectFilter::card_in_hand().any_of(vec![ObjectFilter::card_in_hand().subtype("Spirit"), ObjectFilter::card_in_hand().subtype("Arcane")]))], vec![],
    Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges {
        add_types: vec![CardType::Artifact, CardType::Creature], set_subtypes: Some(strings(&["Cat"])),
        set_base_pt_amounts: Some((discarded(), discarded())), ..Default::default() }))).with_text("{2}, Discard a Spirit or Arcane card: This artifact becomes an X/X Cat artifact creature until end of turn, where X is the discarded card's mana value."))
}
