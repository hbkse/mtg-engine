use crate::helpers::*;
use crate::ids::SAHEELIS_DIRECTIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Saheeli's Directive: Improvise (Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Reveal the top X cards of your library. You may put any number of artifact cards with mana value X or less from among them onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAHEELIS_DIRECTIVE, "Saheeli's Directive", "{X}{R}{R}{R}")
        .with_ability(Ability::improvise())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::X),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Artifact)
                        .max_mana_value_amount(Amount::X),
                    min: 0,
                    max: 999,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
}
