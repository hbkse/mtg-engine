use crate::ids::BOUND_DETERMINED;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Bound // Determined
// Bound ({3}{B}{G}, Instant): Sacrifice a creature. Return up to X cards from your graveyard to your hand, where X is the number of colors that creature was. Exile this card.
// Determined ({G}{U}, Instant): Other spells you control can't be countered this turn. Draw a card.
pub fn card() -> CardDefinition {
    let id = BOUND_DETERMINED;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Bound", "{3}{B}{G}").spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                // Rule 608.2h: the colors it had as it last existed.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().you_own(),
                    count: Amount::Quantity {
                        of: Objects::named("sacrificed"),
                        what: Quantity::ColorCount,
                    },
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
                // Rule 608.2n: exiled as it finishes resolving.
                Effect::exile(Objects::This),
            ]),
        ),
        CardDefinition::instant(id, "Determined", "{G}{U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::cant_be_countered(ObjectFilter::spell().you_control().other()),
                )]),
                Effect::draw(1),
            ]),
        ),
    )
}
