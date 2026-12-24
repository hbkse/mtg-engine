use crate::helpers::*;
use crate::ids::GROTAG_SIEGE_RUNNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grotag Siege-Runner: {R}, Sacrifice this creature: Destroy target creature with defender. This creature deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROTAG_SIEGE_RUNNER,
        "Grotag Siege-Runner",
        "{1}{R}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Defender),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // The sacrificed creature, as it last existed, is the source.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("{R}, Sacrifice this creature: Destroy target creature with defender. This creature deals 2 damage to that creature's controller."),
    )
}
