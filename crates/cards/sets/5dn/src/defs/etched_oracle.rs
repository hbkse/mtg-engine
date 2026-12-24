use crate::helpers::*;
use crate::ids::ETCHED_ORACLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Etched Oracle: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// {1}, Remove four +1/+1 counters from this creature: Target player draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETCHED_ORACLE, "Etched Oracle", "{4}", &["Wizard"], 0, 0)
.also_type(CardType::Artifact)
.sunburst()
.with_ability(Ability::activated(vec![
                mana("{1}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 4,
                },
            ], vec![TargetSpec::player()], Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            }).with_text("{1}, Remove four +1/+1 counters from this creature: Target player draws three cards."))
}
