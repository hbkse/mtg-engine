use crate::helpers::*;
use crate::ids::BOLD_BIOCHEMIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bold Biochemist: Power-up — {5}{U}: Put a +1/+1 counter on this creature and draw two cards. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLD_BIOCHEMIST,
        "Bold Biochemist",
        "{1}{U}",
        &["Human", "Scientist"],
        1,
        3,
    )
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{U}")],
            vec![],
            Effect::seq(vec![Effect::plus_one_counters_on_self(1), Effect::draw(2)]),
        )
        .with_text("Power-up — {5}{U}: Put a +1/+1 counter on this creature and draw two cards."),
    )
}
