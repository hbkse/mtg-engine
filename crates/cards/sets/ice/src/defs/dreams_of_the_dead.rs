use crate::helpers::*;
use crate::ids::DREAMS_OF_THE_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Dreams of the Dead: {1}{U}: Return target white or black creature card from your graveyard to the battlefield. That creature gains "Cumulative upkeep {2}." If the creature would leave the battlefield, exile it instead of putting it anywhere else. (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DREAMS_OF_THE_DEAD,"Dreams of the Dead","{3}{U}")
.with_ability(Ability::activated(vec![mana("{1}{U}")], vec![TargetSpec::object(creature_card_in_your_graveyard().color(Color::White).color(Color::Black))], Effect::seq(vec![Effect::put_onto_battlefield(Objects::Target(0)).named("returned"), Effect::Continuous { what: Objects::named("returned"), kind: ContinuousEffectKind::GainAbility(Box::new(Ability::cumulative_upkeep("{2}"))), until_end_of_turn: false }, Effect::exile_instead_of_leaving(Objects::named("returned"))])).with_text("{1}{U}: Return target white or black creature card from your graveyard to the battlefield. That creature gains \"Cumulative upkeep {2}.\" If the creature would leave the battlefield, exile it instead of putting it anywhere else."))
}
