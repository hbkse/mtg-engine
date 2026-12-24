use crate::helpers::*;
use crate::ids::MOMENTARY_BLINK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Momentary Blink: Exile target creature you control, then return it to the battlefield under its owner's control.
// Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENTARY_BLINK, "Momentary Blink", "{1}{W}")
        .with_ability(Ability::flashback("{3}{U}"))
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
}
