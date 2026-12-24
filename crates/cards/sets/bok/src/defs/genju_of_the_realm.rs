use crate::helpers::*;
use crate::ids::GENJU_OF_THE_REALM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Genju of the Realm: Enchant land
// {2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample until end of turn. It's still a land.
// When enchanted land is put into a graveyard, you may return Genju of the Realm from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GENJU_OF_THE_REALM, "Genju of the Realm", "{W}{U}{B}{R}{G}", ObjectFilter::permanent().with_type(CardType::Land))
.legendary()
.with_ability(genju_animates(CharacteristicChanges {
    set_base_pt: Some((8, 12)), add_supertypes: vec![Supertype::Legendary],
    add_abilities: vec![Ability::Keyword(Keyword::Trample)],
    ..Default::default()
}, "{2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample until end of turn. It's still a land."))
.with_ability(genju_returns("When enchanted land is put into a graveyard, you may return Genju of the Realm from your graveyard to your hand."))
}
