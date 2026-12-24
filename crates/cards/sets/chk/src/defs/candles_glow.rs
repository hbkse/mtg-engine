use crate::ids::CANDLES_GLOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Candles' Glow: Prevent the next 3 damage that would be dealt to any target this turn. You gain life equal to the damage prevented this way.
// Splice onto Arcane {1}{W} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CANDLES_GLOW, "Candles' Glow", "{1}{W}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{1}{W}"))
        .spell(
            vec![TargetSpec::any_target()],
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(3))
                .then(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                })
                .effect(),
        )
}
