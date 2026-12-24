use crate::ids::DAYDREAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Daydream: Exile target creature you control, then return that card to the battlefield under its owner's control with a +1/+1 counter on it.
// Flashback {2}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAYDREAM, "Daydream", "{W}")
        .with_ability(Ability::flashback("{2}{W}"))
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                },
            ]),
        )
}
