use crate::ids::OKAUN_EYE_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Okaun, Eye of Chaos: Partner with Zndrsplt, Eye of Wisdom (When this creature enters, target player may put Zndrsplt into their hand from their library, then shuffle.)
// At the beginning of combat on your turn, flip a coin until you lose a flip.
// Whenever a player wins a coin flip, double Okaun's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OKAUN_EYE_OF_CHAOS,
        "Okaun, Eye of Chaos",
        "{4}{R}",
        &["Cyclops", "Berserker"],
        3,
        3,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Zndrsplt, Eye of Wisdom")
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::flip_coins_until_lost(PlayerRef::Controller),
        )
        .with_text("At the beginning of combat on your turn, flip a coin until you lose a flip."),
    )
    // Rule 705.2: only the player who flips a coin wins or loses it.
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::won_flip(Who::Any, true)),
            vec![],
            Effect::double_power_toughness(Objects::This),
        )
        .with_text("Whenever a player wins a coin flip, double Okaun's power and toughness until end of turn."),
    )
}
