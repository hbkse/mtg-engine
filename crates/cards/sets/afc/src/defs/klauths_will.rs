use crate::helpers::*;
use crate::ids::KLAUTHS_WILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Klauth's Will: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Breathe Flame — Klauth's Will deals X damage to each creature without flying.
// • Smash Relics — Destroy up to X target artifacts and/or enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KLAUTHS_WILL, "Klauth's Will", "{X}{R}{R}{G}")
        .modal(vec![
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                    amount: Amount::X,
                },
            ),
            (
                vec![TargetSpec::object(artifact_or_enchantment()).up_to_x()],
                Effect::Destroy(Objects::EachTarget),
            ),
        ])
        // Rules 700.2d / 601.2b / 903.3: judged as the modes are chosen;
        // the commander may be anyone's.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
