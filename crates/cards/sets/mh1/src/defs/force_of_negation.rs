use crate::helpers::ice_age::pitch_on_others_turns;
use crate::ids::FORCE_OF_NEGATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Force of Negation: If it's not your turn, you may exile a blue card from your hand rather than pay this spell's mana cost.
// Counter target noncreature spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_OF_NEGATION, "Force of Negation", "{1}{U}{U}")
        .with_ability(pitch_on_others_turns(Color::Blue))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::spell().not_type(CardType::Creature),
            )],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
        )
}
