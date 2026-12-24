use crate::helpers::*;
use crate::ids::EXPANSION_EXPLOSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Expansion // Explosion
// Expansion ({U/R}{U/R}, Instant): Copy target instant or sorcery spell with mana value 4 or less. You may choose new targets for the copy.
// Explosion ({X}{U}{U}{R}{R}, Instant): Explosion deals X damage to any target. Target player draws X cards.
pub fn card() -> CardDefinition {
    let id = EXPANSION_EXPLOSION;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Expansion", "{U/R}{U/R}").spell(
            vec![TargetSpec::object(
                instant_or_sorcery_spell().max_mana_value(4),
            )],
            Effect::copy_spell(0),
        ),
        CardDefinition::instant(id, "Explosion", "{X}{U}{U}{R}{R}").spell(
            vec![
                TargetSpec::any_target(),
                TargetSpec::player().separate_word(),
            ],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
                Effect::DrawCards {
                    player: PlayerRef::Target(1),
                    count: Amount::X,
                },
            ]),
        ),
    )
}
