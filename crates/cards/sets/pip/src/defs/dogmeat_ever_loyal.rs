use crate::helpers::*;
use crate::ids::DOGMEAT_EVER_LOYAL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dogmeat, Ever Loyal: When Dogmeat enters, mill five cards, then return an Aura or Equipment card from your graveyard to your hand.
// Whenever a creature you control that's enchanted or equipped attacks, create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOGMEAT_EVER_LOYAL, "Dogmeat, Ever Loyal", "{R}{G}{W}", &["Dog"], 3, 3).legendary().with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![ Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(5) },
 Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::Graveyard, filter: ObjectFilter::card_in_graveyard().you_own().subtype("Aura").subtype("Equipment"), min: 1, max: 1, destination: CardDestination::Hand, rest: RestDestination::Stay, together: vec![] } ])).with_text("When Dogmeat enters, mill five cards, then return an Aura or Equipment card from your graveyard to your hand.")).with_ability(Ability::triggered(Trigger::attacks(creatures_you_control().any_of(vec![ObjectFilter::creature().enchanted(true), ObjectFilter::creature().equipped(true)])), vec![], Effect::create_tokens(token("pip", token_ids::JUNK), 1)).with_text("Whenever a creature you control that's enchanted or equipped attacks, create a Junk token."))
}
