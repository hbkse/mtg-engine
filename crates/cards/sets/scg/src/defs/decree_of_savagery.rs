use crate::helpers::*;
use crate::ids::DECREE_OF_SAVAGERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decree of Savagery: Put four +1/+1 counters on each creature you control.
// Cycling {4}{G}{G} ({4}{G}{G}, Discard this card: Draw a card.)
// When you cycle this card, you may put four +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECREE_OF_SAVAGERY, "Decree of Savagery", "{7}{G}{G}")
        .spell(
            vec![],
            plus_one(Objects::Matching(creatures_you_control()), 4),
        )
        .with_ability(Ability::cycling("{4}{G}{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::creature()],
                may(plus_one(Objects::Target(0), 4)),
            )
            .with_text(
                "When you cycle this card, you may put four +1/+1 counters on target creature.",
            ),
        )
}
