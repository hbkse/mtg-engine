use crate::helpers::*;
use crate::ids::ELSPETHS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Elspeth's Talent: Enchant planeswalker
// Enchanted planeswalker has "[+1]: Create three 1/1 white Soldier creature tokens."
// Whenever you activate a loyalty ability of enchanted planeswalker, creatures you control get +2/+2 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELSPETHS_TALENT,
        "Elspeth's Talent",
        "{2}{W}{W}",
        planeswalker(),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("moc", token_ids::SOLDIER_1_1_WHITE), 3),
        )
        .with_text("+1: Create three 1/1 white Soldier creature tokens."),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::LoyaltyAbility)
                    .source(ObjectFilter::attached()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::call("team", Objects::Matching(creatures_you_control())),
                Effect::pump(Objects::named("team"), 2, 2),
                Effect::gain_keyword(Objects::named("team"), Keyword::Vigilance),
            ]),
        )
        .with_text("Whenever you activate a loyalty ability of enchanted planeswalker, creatures you control get +2/+2 and gain vigilance until end of turn."),
    )
}
