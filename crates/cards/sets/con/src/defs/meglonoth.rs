use crate::ids::MEGLONOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Meglonoth: Vigilance, trample
// Whenever this creature blocks a creature, this creature deals damage to that creature's controller equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEGLONOTH, "Meglonoth", "{3}{R}{G}{W}", &["Beast"], 6, 6)
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Whenever this creature blocks a creature, this creature deals damage to that creature's controller equal to this creature's power."),
        )
}
