use crate::helpers::*;
use crate::ids::REVENGE_OF_THE_HUNTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Revenge of the Hunted: Until end of turn, target creature gets +6/+6 and gains trample, and all creatures able to block it this turn do so.
// Miracle {G} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVENGE_OF_THE_HUNTED, "Revenge of the Hunted", "{4}{G}{G}")
        .with_ability(Ability::miracle("{G}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                pump_and_grant(0, 6, 6, Keyword::Trample),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::Restriction {
                        filter: ObjectFilter::attached_self(),
                        restriction: Restriction::AllAbleToBlockDoSo,
                    }),
                ),
            ]),
        )
}
