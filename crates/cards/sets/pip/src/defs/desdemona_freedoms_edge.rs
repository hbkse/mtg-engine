use crate::ids::DESDEMONA_FREEDOMS_EDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Desdemona, Freedom's Edge: Vigilance
// Whenever Desdemona attacks, target creature card in your graveyard that's an artifact or that has mana value 3 or less gains escape until end of turn. The escape cost is equal to its mana cost plus exile two other cards from your graveyard. (You may cast it from your graveyard for its escape cost this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESDEMONA_FREEDOMS_EDGE, "Desdemona, Freedom's Edge", "{2}{R}{W}", &["Human", "Rogue"], 3, 4).legendary().with_keywords(&[Keyword::Vigilance]).with_ability(Ability::triggered(Trigger::this_attacks(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Creature).any_of(vec![ObjectFilter::card_in_graveyard().with_type(CardType::Artifact), ObjectFilter::card_in_graveyard().max_mana_value(3)]))], // Rules 702.138a / 611.2a: a granted escape, this turn.
Effect::gain_ability(Objects::Target(0), Ability::escape_equal_to_mana_cost(2))).with_text("Whenever Desdemona attacks, target creature card in your graveyard that's an artifact or that has mana value 3 or less gains escape until end of turn. The escape cost is equal to its mana cost plus exile two other cards from your graveyard."))
}
