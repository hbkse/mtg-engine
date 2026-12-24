use crate::ids::A_I_M_SCIENTISTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// A.I.M. Scientists: When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        A_I_M_SCIENTISTS,
        "A.I.M. Scientists",
        "{3}{U}",
        &["Human", "Scientist", "Villain"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When this creature enters, it connives."),
    )
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
