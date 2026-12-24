use crate::helpers::*;
use crate::ids::ANATHEMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Anathemancer: When this creature enters, it deals damage to target player equal to the number of nonbasic lands that player controls.
// Unearth {5}{B}{R} ({5}{B}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANATHEMANCER, "Anathemancer", "{1}{B}{R}", &["Zombie", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .not_supertype(Supertype::Basic)
                            .controlled_by(ControllerFilter::TargetPlayer(0)),
                    ),
                },
            )
            .with_text("When this creature enters, it deals damage to target player equal to the number of nonbasic lands that player controls."),
        )
        .with_ability(Ability::unearth("{5}{B}{R}"))
}
