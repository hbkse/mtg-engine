use crate::helpers::*;
use crate::ids::KELSIEN_THE_PLAGUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Kelsien, the Plague: Vigilance, haste
// Kelsien gets +1/+1 for each experience counter you have.
// {T}: Kelsien deals 1 damage to target creature you don't control. When that creature dies this turn, you get an experience counter.
pub fn card() -> CardDefinition {
    let experience = || Amount::experience(PlayerRef::Controller);
    CardDefinition::creature(
        KELSIEN_THE_PLAGUE,
        "Kelsien, the Plague",
        "{R}{W}{B}",
        &["Human", "Assassin"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: experience(),
        toughness: experience(),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
                // Rule 603.7b: a delayed trigger that lasts this turn, one
                // for each time this resolves (ruling).
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::experience(PlayerRef::Controller, 1),
                )
                .this_turn(),
            ]),
        )
        .with_text("{T}: Kelsien deals 1 damage to target creature you don't control. When that creature dies this turn, you get an experience counter."),
    )
}
