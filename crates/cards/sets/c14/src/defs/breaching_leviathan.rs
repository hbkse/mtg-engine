use crate::ids::BREACHING_LEVIATHAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Breaching Leviathan: When this creature enters, if you cast it from your hand, tap all nonblue creatures. Those creatures don't untap during their controllers' next untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BREACHING_LEVIATHAN, "Breaching Leviathan", "{7}{U}{U}", &["Leviathan"], 9, 9).with_ability(
    Ability::triggered_if(
        Trigger::this_enters(),
        Condition::CastFromHand,
        vec![],
        // "Those creatures": every nonblue creature, tapped already or not.
        Effect::seq(vec![
            Effect::call(
                "nonblue",
                Objects::Matching(ObjectFilter::creature().not_color(Color::Blue)),
            ),
            Effect::Tap(Objects::named("nonblue")),
            Effect::doesnt_untap_during_next_untap_step(Objects::named("nonblue"), None),
        ]),
    )
    .with_text("When this creature enters, if you cast it from your hand, tap all nonblue creatures. Those creatures don't untap during their controllers' next untap steps."),
)
}
