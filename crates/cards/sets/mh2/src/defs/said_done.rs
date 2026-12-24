use crate::helpers::instant_or_sorcery_in_your_graveyard;
use crate::ids::SAID_DONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Said // Done
// Said ({2}{U}, Sorcery): Return target instant or sorcery card from your graveyard to your hand.
// Done ({3}{U}, Instant): Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    let id = SAID_DONE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Said", "{2}{U}").spell(
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        CardDefinition::instant(id, "Done", "{3}{U}").spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                // Rules 502.3 / 611.2a.
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        ),
    )
}
