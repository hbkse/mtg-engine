use crate::helpers::*;
use crate::ids::ETHERIUM_PTERAMANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Etherium Pteramander: Flying
// This creature can block only creatures with flying.
// {6}{B}: Adapt 4. This ability costs {1} less to activate for each other artifact you control. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETHERIUM_PTERAMANDER, "Etherium Pteramander", "{B}", &["Salamander", "Drake"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                )),
                ..ActivatedAbility::new(vec![mana("{6}{B}")], vec![], Effect::adapt(4))
            })
            .with_text("{6}{B}: Adapt 4. This ability costs {1} less to activate for each other artifact you control."),
        )
}
