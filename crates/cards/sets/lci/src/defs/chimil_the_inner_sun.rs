use crate::ids::CHIMIL_THE_INNER_SUN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Chimil, the Inner Sun: Spells you control can't be countered.
// At the beginning of your end step, discover 5. (Exile cards from the top of your library until you exile a nonland card with mana value 5 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMIL_THE_INNER_SUN, "Chimil, the Inner Sun", "{6}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().you_control(),
        )))
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::your_end_step(),
                vec![],
                Effect::discover(PlayerRef::Controller, Amount::Fixed(5)),
            )
            .with_text("At the beginning of your end step, discover 5."),
        )
}
