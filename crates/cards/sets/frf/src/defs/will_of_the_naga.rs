use crate::ids::WILL_OF_THE_NAGA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Will of the Naga: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILL_OF_THE_NAGA, "Will of the Naga", "{4}{U}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
}
