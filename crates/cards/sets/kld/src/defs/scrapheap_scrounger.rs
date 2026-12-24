use crate::helpers::*;
use crate::ids::SCRAPHEAP_SCROUNGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scrapheap Scrounger: This creature can't block.
// {1}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRAPHEAP_SCROUNGER, "Scrapheap Scrounger", "{2}", &["Construct"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(graveyard_ability(
            vec![
                mana("{1}{B}"),
                Cost::ExileMatching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature)
                        .other(),
                ),
            ],
            Effect::put_onto_battlefield(Objects::This),
            None,
            "{1}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to the battlefield.",
        ))
}
