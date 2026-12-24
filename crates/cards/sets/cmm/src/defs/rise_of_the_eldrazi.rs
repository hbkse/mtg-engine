use crate::helpers::*;
use crate::ids::RISE_OF_THE_ELDRAZI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rise of the Eldrazi: This spell can't be countered.
// Destroy target permanent. Target player draws four cards. Take an extra turn after this one.
// Exile Rise of the Eldrazi.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_OF_THE_ELDRAZI, "Rise of the Eldrazi", "{9}{C}{C}{C}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent()),
                TargetSpec::player(),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::DrawCards {
                    player: PlayerRef::Target(1),
                    count: Amount::Fixed(4),
                },
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
                // Rule 608.2n: exiled as it finishes resolving.
                Effect::exile(Objects::This),
            ]),
        )
}
