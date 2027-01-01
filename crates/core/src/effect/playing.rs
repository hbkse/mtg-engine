//! The cards an effect lets a player play, for how long and on what terms.

use super::{Amount, Condition, Objects, PlayerRef, up_to_or_saved_only_one_flag};
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// The rest of an effect that lets a card be played (rules 400.7h-i: it
/// applies to the spell or permanent the card becomes).
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct PlayTerms {
    /// The player who may play it; `None` is the effect's controller.
    pub player: Option<PlayerRef>,
    /// "Mana of any type can be spent to cast that spell" (609.4b).
    pub any_mana: bool,
    /// "You may spend mana as though it were mana of any color to cast that
    /// spell" (609.4b): it doesn't pay for {C} (107.4c), unlike `any_mana`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_color: bool,
    /// "You may spend colorless mana as though it were mana of any color to
    /// cast that spell" (609.4b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub colorless_as_any_color: bool,
    /// "Each spell cast this way costs {N} more to cast" (601.2f).
    pub extra_generic: u32,
    /// "If that spell doesn't target [filter], it costs {N} more to cast
    /// this way" (rules 601.2c, 601.2f): `extra_generic` applies only when
    /// none of the spell's chosen targets is an object matching this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_generic_unless_targets: Option<ObjectFilter>,
    /// "Spells cast this way cost {N} less" (rules 601.2f, 118.7a), computed
    /// as the permission is given; "that spell has undaunted" (702.125a) is
    /// N the number of opponents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub less: Option<Amount>,
    /// "Each land played this way enters tapped" (614.1c).
    pub lands_enter_tapped: bool,
    /// "If you do, it enters tapped" (rules 614.1c, 400.7h-i): the
    /// permanent the card becomes, as a land played or a permanent spell
    /// cast this way, enters tapped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub permanents_enter_tapped: bool,
    /// "If that spell would be put into a graveyard, exile it instead"
    /// (614.1a, 400.7h).
    #[serde(default)]
    pub exiled_instead_of_graveyard: bool,
    /// "If you cast a spell this way, pay life equal to its mana value
    /// rather than pay its mana cost" (rule 118.9: an alternative cost the
    /// effect requires, 118.9b): cast with `AlternativeCost::LifeEqualToManaValue`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub life_for_mana_value: bool,
    /// "You may cast it by waterbending {X} rather than paying its mana
    /// cost, where X is its mana value" (rules 118.9b, 701.67a): cast with
    /// `AlternativeCost::WaterbendManaValue`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waterbend_for_mana_value: bool,
    /// "You may play it if [condition]" (rule 601.3: the permission applies
    /// only while the condition holds, judged for the player who may play
    /// it, e.g. "if you control a Kavu").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
    /// "You may play a card exiled with [this]" (`Some(1)`) / "you may play
    /// up to two of those cards" (`Some(2)`) (rule 601.3): any N of the
    /// cards, each chosen as it's played; playing the Nth uses the
    /// permission up for all of them (`PlayPermission::group`). Saved
    /// before "up to N" as `"only_one": true`, which still loads.
    #[serde(
        default,
        alias = "only_one",
        deserialize_with = "up_to_or_saved_only_one_flag",
        skip_serializing_if = "Option::is_none"
    )]
    pub up_to: Option<u32>,
    /// "If that spell would be put into a graveyard, put it on the bottom
    /// of its owner's library instead" (614.1a, 400.7h).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub library_bottom_instead_of_graveyard: bool,
    /// "You may cast an instant or sorcery spell from among them" (rule
    /// 601.3): only a spell matching this, judged as proposed (an Adventure
    /// by its inset spell, 716.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spells: Option<ObjectFilter>,
    /// "For each nonland card type, you may cast a spell of that type from
    /// among them" (rule 601.3): these types, one spell for each. A spell of
    /// several of them (judged as proposed) counts as the one its caster
    /// names (`CastSpell::permanent_type`). Only for spells (`cast_only`);
    /// `up_to` isn't used with it. Empty: no such limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub one_of_each_type: Vec<crate::card::CardType>,
}

/// How long a permission to play a card from an unusual zone lasts.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum PlayUntil {
    EndOfTurn,
    /// "Until the end of your next turn."
    EndOfYourNextTurn,
    /// "During your next turn, you may play [it]" (rule 611.2a): only during
    /// the next turn of the effect's controller to begin after it resolves,
    /// not before, whoever's turn it resolves in.
    DuringYourNextTurn,
    /// "For as long as it remains exiled": the card becomes a new object
    /// when it leaves (400.7), so the permission lasts while it doesn't.
    WhileExiled,
    /// "For as long as you control [this permanent]" (rule 611.2b): until
    /// the source leaves the battlefield or its controller changes (and
    /// while the card stays where it is, 400.7).
    WhileYouControlSource,
    /// "For as long as [this permanent] remains on the battlefield" (rule
    /// 611.2b): until the source leaves the battlefield (400.7: even if it
    /// returns), whoever controls it (and while the card stays where it
    /// is).
    WhileSourceOnBattlefield,
    /// "Until you exile another card with [this permanent]" (rules 611.2a,
    /// 607.2a): until the source's linked ability exiles another card with
    /// it.
    UntilSourceExilesAnother,
    /// "Until your next end step" (rule 611.2a: it lasts as stated): it
    /// ends as the next end step of the effect's controller begins ("your"
    /// is the controller's, whoever may play the card: "until your next
    /// end step, each player may play the card they exiled this way").
    YourNextEndStep,
    /// "Until that player's next end step, they may play [it]" (rule
    /// 611.2a): it ends as the next end step of the player who may play it
    /// begins.
    ThatPlayersNextEndStep,
    /// "Until the beginning of your next upkeep" (rule 611.2a): it ends as
    /// the next upkeep step of the player who may play it begins.
    YourNextUpkeep,
    /// "Until your next turn" (rules 611.2a, 500.4): it ends as the next
    /// turn of the effect's controller begins ("your" is the controller's,
    /// whoever may play the card: "until your next turn, players may play
    /// cards they exiled this way").
    YourNextTurn,
    /// "Until end of combat on your next turn" (rules 611.2a, 511.2): it
    /// ends as the combat phase of the next turn of the effect's controller
    /// ends, or with that turn if it has none.
    EndOfCombatOnYourNextTurn,
}

/// Which cards an effect looks at or reveals.
#[allow(clippy::large_enum_variant)]
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CardSource {
    /// The top N cards of the chooser's library (looked at, rule 401.5).
    TopOfLibrary(u32),
    /// The top X cards, X computed ("the top X cards of your library").
    TopOfLibraryAmount(Amount),
    /// The chooser's whole library (a search, rule 701.23a).
    Library,
    /// The referenced player's hand, revealed (rule 701.20a).
    HandOf(PlayerRef),
    /// The chooser's graveyard.
    Graveyard,
    /// The chooser's hand and graveyard ("from your hand or graveyard").
    HandAndGraveyard,
    /// Another player's whole library ("search target opponent's library").
    LibraryOf(PlayerRef),
    /// The top N cards of another player's library.
    TopOfLibraryOf { of: PlayerRef, count: u32 },
    /// The referenced player's graveyard.
    GraveyardOf(PlayerRef),
    /// Every permanent the referenced player controls ("separate all
    /// permanents target player controls into two piles"; rule 700.3c:
    /// objects grouped into piles don't leave their zone).
    PermanentsOf(PlayerRef),
    /// Every object matching the filter, wherever it is ("separate all
    /// creature cards in your graveyard into two piles", "all nontoken lands
    /// they control"; rule 700.3c).
    Matching(ObjectFilter),
    /// "From among the cards milled / discarded / exiled this way": the
    /// cards the previous instruction moved, wherever they are now, as long
    /// as that zone is public (rules 701.17c, 400.7j: a replacement effect
    /// may have put a milled card into exile instead, 614.1a). Pair it with
    /// a filter of `FilterZone::Any`.
    LastMoved,
    /// "From among them": those objects, wherever they are now, as long as
    /// that zone is public (rules 701.17c, 400.7j: a replacement effect may
    /// have put a milled card into exile instead, 614.1a). Pair it with a
    /// filter of `FilterZone::Any`.
    Those(Objects),
    /// Several of these searched together (rule 701.23a: "search target
    /// opponent's graveyard, hand, and library"): all their cards. A search
    /// that includes a library shuffles only the libraries searched
    /// (`RestDestination::ShuffleLibrary`). "Search [A] and/or [B]" is a
    /// choice of which to search (`Effect::search_and_or`).
    Several(Vec<CardSource>),
}

impl CardSource {
    /// Whether looking at these cards searches a library (rule 701.23a;
    /// looking at its top cards isn't a search, 401.5).
    pub fn searches_library(&self) -> bool {
        match self {
            CardSource::Library | CardSource::LibraryOf(_) => true,
            CardSource::Several(parts) => parts.iter().any(CardSource::searches_library),
            _ => false,
        }
    }
}
