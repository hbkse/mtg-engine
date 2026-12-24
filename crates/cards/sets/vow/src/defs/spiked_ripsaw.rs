use crate::ids::SPIKED_RIPSAW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spiked Ripsaw: Equipped creature gets +3/+3.
// Whenever equipped creature attacks, you may sacrifice a Forest. If you do, that creature gains trample until end of turn.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SPIKED_RIPSAW, "Spiked Ripsaw", "{2}{G}", "{3}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: mtg_engine_core::effect::ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .subtype("Forest")
                            .you_control(),
                    },
                    then: Some(Box::new(Effect::gain_keyword(
                        Objects::Triggering,
                        Keyword::Trample,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever equipped creature attacks, you may sacrifice a Forest. If you do, that creature gains trample until end of turn."),
        )
}
