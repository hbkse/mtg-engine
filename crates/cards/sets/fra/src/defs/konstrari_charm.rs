use crate::helpers::*;
use crate::ids::KONSTRARI_CHARM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Konstrari Charm: Choose one — • Konstrari Charm deals 6 damage to target creature with flying. • Put two +1/+1 counters on target creature. It gains trample until end of turn. • Add {C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KONSTRARI_CHARM, "Konstrari Charm", "{R}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::damage(6, 0),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
                Effect::gain_keyword(Objects::Target(0), Trample),
            ]),
        ),
        (
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 3])),
        ),
    ])
}
