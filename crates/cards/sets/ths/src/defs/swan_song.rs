use crate::helpers::*;
use crate::ids::SWAN_SONG;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swan Song: Counter target enchantment, instant, or sorcery spell. Its controller creates a 2/2 blue Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWAN_SONG, "Swan Song", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().any_type(&[
            CardType::Enchantment,
            CardType::Instant,
            CardType::Sorcery,
        ]))],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("ths", token_ids::BIRD_2_2_BLUE_FLYING),
                Amount::Fixed(1),
            ),
        ]),
    )
}
