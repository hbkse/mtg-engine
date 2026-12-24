use crate::ids::LEGOLASS_QUICK_REFLEXES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legolas's Quick Reflexes: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Untap target creature. Until end of turn, it gains reach, hexproof, and "Whenever this creature becomes tapped, it deals damage equal to its power to up to one target creature."
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEGOLASS_QUICK_REFLEXES, "Legolas's Quick Reflexes", "{G}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::triggered(
                        Trigger::becomes_tapped(ObjectFilter::attached_self()),
                        vec![TargetSpec::creature().optional()],
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                        },
                    )
                    .with_text("Whenever this creature becomes tapped, it deals damage equal to its power to up to one target creature."),
                ),
            ]),
        )
}
