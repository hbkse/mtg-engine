use crate::ids::CREEPY_PUPPETEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Creepy Puppeteer: Haste
// Whenever this creature attacks, if you attacked with exactly one other creature this combat, you may have that creature's base power and toughness become 4/3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CREEPY_PUPPETEER, "Creepy Puppeteer", "{3}{R}", &["Human", "Rogue"], 4, 3)
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::triggered_if(
        Trigger::this_attacks(),
        Condition::Happened {
            event: EventFilter::attacked(Who::You)
                .with(EventPredicate::AmountAtLeast(2))
                .with(EventPredicate::AmountAtMost(2)),
            window: Window::ThisCombat,
        },
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::set_base_power_toughness(
                Objects::Matching(ObjectFilter::creature().attacking().other()),
                Amount::Fixed(4),
                Amount::Fixed(3),
                true,
            )),
        },
    )
    .with_text("Whenever this creature attacks, if you attacked with exactly one other creature this combat, you may have that creature's base power and toughness become 4/3 until end of turn."))
}
