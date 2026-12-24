use crate::ids::DR_MADISON_LI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dr. Madison Li: Whenever you cast an artifact spell, you get {E} (an energy counter).
// {T}, Pay {E}: Target creature gets +1/+0 and gains trample and haste until end of turn.
// {T}, Pay {E}{E}{E}: Draw a card.
// {T}, Pay {E}{E}{E}{E}{E}: Return target artifact card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DR_MADISON_LI, "Dr. Madison Li", "{U}{R}{W}", &["Human", "Scientist"], 2, 3).legendary().with_ability(Ability::triggered(Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)), vec![], Effect::energy(PlayerRef::Controller, 1)).with_text("Whenever you cast an artifact spell, you get {E} (an energy counter).")).with_ability(Ability::activated(vec![Cost::Tap, Cost::PayEnergy(1)], vec![TargetSpec::creature()], Effect::seq(vec![Effect::pump(0, 1, 0), Effect::gain_keyword(Objects::Target(0), Keyword::Trample), Effect::gain_keyword(Objects::Target(0), Keyword::Haste)])).with_text("{T}, Pay {E}: Target creature gets +1/+0 and gains trample and haste until end of turn.")).with_ability(Ability::activated(vec![Cost::Tap, Cost::PayEnergy(3)], vec![], Effect::draw(1)).with_text("{T}, Pay {E}{E}{E}: Draw a card.")).with_ability(Ability::activated(vec![Cost::Tap, Cost::PayEnergy(5)], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Artifact))], Effect::PutOntoBattlefield { what: Objects::Target(0), owner_controls: false, tapped: true, counters: vec![], under: None, attached_to: None }).with_text("{T}, Pay {E}{E}{E}{E}{E}: Return target artifact card from your graveyard to the battlefield tapped."))
}
