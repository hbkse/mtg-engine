use crate::helpers::*;
use crate::ids::THE_MASTER_TRANSCENDENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// The Master, Transcendent: When The Master enters, target player gets two rad counters.
// {T}: Put target creature card in a graveyard that was milled this turn onto the battlefield under your control. It's a green Mutant with base power and toughness 3/3. (It loses its other colors and creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_MASTER_TRANSCENDENT, "The Master, Transcendent", "{1}{B}{G}{U}", &["Mutant"], 2, 4).also_type(CardType::Artifact).legendary().with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::rad_counters(PlayerRef::Target(0), 2)).with_text("When The Master enters, target player gets two rad counters.")).with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature).events_this_turn(EventFilter::milled(Who::Any, ObjectFilter::in_zone(FilterZone::Any)), EventRole::Object))], Effect::seq(vec![
 // Rule 611.2e: a green 3/3 Mutant as it enters, in place of its other colors and creature types (205.1a).
 Effect::EntersWith { what: Objects::Target(0), changes: CharacteristicChanges { set_colors: Some(vec![Color::Green]), lose_all_creature_types: true, add_subtypes: strings(&["Mutant"]), set_base_pt: Some((3, 3)), ..Default::default() } },
 Effect::put_onto_battlefield(Objects::Target(0)) ])).with_text("{T}: Put target creature card in a graveyard that was milled this turn onto the battlefield under your control. It's a green Mutant with base power and toughness 3/3."))
}
