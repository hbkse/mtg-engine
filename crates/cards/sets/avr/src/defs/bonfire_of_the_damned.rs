use crate::ids::BONFIRE_OF_THE_DAMNED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bonfire of the Damned: Bonfire of the Damned deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.
// Miracle {X}{R} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BONFIRE_OF_THE_DAMNED, "Bonfire of the Damned", "{X}{X}{R}")
        .with_ability(Ability::miracle("{X}{R}"))
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Each(
                        ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                    ),
                ]),
                amount: Amount::X,
            },
        )
}
