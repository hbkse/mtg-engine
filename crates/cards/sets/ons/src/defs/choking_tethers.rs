use crate::helpers::*;
use crate::ids::CHOKING_TETHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Choking Tethers: Tap up to four target creatures.
// Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// When you cycle this card, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHOKING_TETHERS, "Choking Tethers", "{3}{U}")
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(4))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{1}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::creature()],
                may(Effect::Tap(Objects::Target(0))),
            )
            .with_text("When you cycle this card, you may tap target creature."),
        )
}
