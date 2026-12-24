use crate::helpers::*;
use crate::ids::COMPLICATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Complicate: Counter target spell unless its controller pays {3}.
// Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// When you cycle this card, you may counter target spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPLICATE, "Complicate", "{2}{U}")
        .spell(
            vec![TargetSpec::spell()],
            counter_unless_pays(ResolutionCost::Mana {
                mana: cost("{3}"),
                life: 0,
            }),
        )
        .with_ability(Ability::cycling("{2}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::spell()],
                may(counter_unless_pays(ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                })),
            )
            .with_text("When you cycle this card, you may counter target spell unless its controller pays {1}."),
        )
}
