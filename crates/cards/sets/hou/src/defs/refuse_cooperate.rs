use crate::helpers::*;
use crate::ids::REFUSE_COOPERATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Refuse // Cooperate
// Refuse ({3}{R}, Instant): Refuse deals damage to target spell's controller equal to that spell's mana value.
// Cooperate ({2}{U}, Instant): Aftermath (Cast this spell only from your graveyard. Then exile it.) Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let id = REFUSE_COOPERATE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Refuse", "{3}{R}").spell(
            vec![TargetSpec::spell()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ),
        CardDefinition::instant(id, "Cooperate", "{2}{U}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::object(instant_or_sorcery_spell())],
                // Rule 707.10c: the copy's controller may choose new targets.
                Effect::copy_spell(0),
            ),
    )
}
